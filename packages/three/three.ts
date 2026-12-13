/* A grown tree as Three.js objects, from `telperion`'s public output alone.
 *
 * The wood is one mesh a chunk on one bark material; the leaves and the
 * flowers are one instanced mesh each, every placement's matrix rebuilt by
 * `leafTransform` and its colour varied by the family's own rows
 * (`./colour`). Only standard materials and instancing are used, so the same
 * group draws under `WebGLRenderer` and `WebGPURenderer`. */
import {
  BufferAttribute, BufferGeometry, Color, DoubleSide, Group, InstancedBufferAttribute, InstancedMesh, Mesh,
  MeshStandardMaterial, type Material, type MeshStandardMaterialParameters, type Object3D,
} from "three";
import { decodeNormals, LEAF_WORDS, leafTransform, leafWords, type Family, type LeafReference, type SurfaceChunk, type TreeOutput } from "telperion";
import { instanceColours, type Rgb, type Variation } from "./colour";

type Rows = Family["material"];

/** The tree's meshes, owning every geometry and material they draw with. */
export class TelperionThreeTree extends Group {
  private disposed = false;
  /** The children this tree added, built or copied, which dispose() detaches. */
  private readonly meshes: Object3D[];
  /** The instanced meshes whose instance buffers this tree frees. */
  private readonly instanced: InstancedMesh[];

  constructor(private readonly parts: Mesh[] = [], private readonly materials: Material[] = []) {
    super();
    this.meshes = [...parts];
    this.instanced = parts.filter(part => part instanceof InstancedMesh);
    if (parts.length) this.add(...parts);
  }

  /** Three.js clones through here. A clone shares this tree's geometries and
   * materials, which this tree frees, and owns the instance buffers Three.js
   * copied for its own instanced meshes. */
  copy(source: Object3D, recursive?: boolean): this {
    const had = this.children.length;
    super.copy(source, recursive);
    const copied = this.children.slice(had);
    this.meshes.push(...copied);
    for (const child of copied) if (child instanceof InstancedMesh) this.instanced.push(child);
    return this;
  }

  /** Frees every geometry, material and instance buffer the tree allocated
   * and removes its meshes; a second call does nothing. */
  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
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
  const material = (parameters: MeshStandardMaterialParameters) => {
    const made = new MeshStandardMaterial(parameters);
    materials.push(made);
    return made;
  };
  if (output.surface) {
    const bark = material({ color: new Color(m.barkRed, m.barkGreen, m.barkBlue), roughness: m.barkRoughness });
    output.surface.chunks.forEach((chunk, k) => parts.push(wood(chunk, k, bark)));
  }
  const leaf = { side: DoubleSide, roughness: 1 - m.cuticleGloss };
  if (output.foliage) {
    const { positions, indices, leaves, reference } = output.foliage;
    const base: Rgb = [m.leafFrontRed, m.leafFrontGreen, m.leafFrontBlue];
    parts.push(placements("foliage", positions, indices, leaves, reference, material(leaf), base, variation));
  }
  if (output.organ) {
    const { positions, indices, leaves, reference } = output.organ;
    const base: Rgb = [m.bloomFrontRed, m.bloomFrontGreen, m.bloomFrontBlue];
    parts.push(placements("flowers", positions, indices, leaves, reference, material(leaf), base, variation));
  }
  return new TelperionThreeTree(parts, materials);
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
