/* A tree's own leaves and flowers in cells of a few metres, for a tree close
 * by: each cell is drawn at the level of the leaf's mesh its distance asks
 * for, and not at all outside the view. A cell the camera is close to is
 * drawn in halves, and halves of those, so that only the leaves right before
 * it are drawn at their finest. */
import {
  Box3, BufferAttribute, BufferGeometry, InstancedBufferAttribute, InstancedInterleavedBuffer, InstancedMesh, InterleavedBufferAttribute, Sphere, Vector3,
  type InterleavedBuffer, type Matrix4, type TypedArray,
} from "three";
import type { TreeOutput } from "telperion";
import { withStalk } from "./leaf";

/** The longest side in metres of a cell nobody is close to. */
const WIDE = 4;
/** The triangles two halves of a cell must save to be worth one draw more. */
const WORTH = 50_000;

/** One level of the mesh of a leaf or a flower: what the largest in the tree
 * strays on it, in metres, and its geometry without any placement. */
interface Level { error: number; triangles: number; geometry: BufferGeometry }

/** What belongs to each placement of a leaf or a flower. */
interface Rows {
  matrices: InstancedBufferAttribute;
  colours: InstancedBufferAttribute | null;
  others: readonly (readonly [string, BufferAttribute | InterleavedBufferAttribute])[];
}

/** `placements` of `rows` alone. */
function picked({ matrices, colours, others }: Rows, placements: readonly number[]): Rows {
  const rows = (array: TypedArray, size: number) => {
    const own = new (array.constructor as new (n: number) => Float32Array)(placements.length * size);
    placements.forEach((from, to) => own.set(array.subarray(from * size, (from + 1) * size) as Float32Array, to * size));
    return own;
  };
  const kept = ({ array, itemSize, normalized }: BufferAttribute) => new InstancedBufferAttribute(rows(array, itemSize), itemSize, normalized);
  // A flower's stage and seat lie in one buffer (`develop`), and stay in one; a cone's columns stay the matrices'.
  const own = kept(matrices), shared = new Map<object, InterleavedBuffer>([[matrices, own as never]]);
  const parted = ({ data, itemSize, offset, normalized }: InterleavedBufferAttribute) => {
    if (!shared.has(data)) shared.set(data, new InstancedInterleavedBuffer(rows(data.array, data.stride), data.stride));
    return new InterleavedBufferAttribute(shared.get(data)!, itemSize, offset, normalized);
  };
  return {
    matrices: own, colours: colours && kept(colours),
    others: others.map(([name, a]) => [name, a instanceof InterleavedBufferAttribute ? parted(a) : kept(a)]),
  };
}

/** The leaves, or the flowers, of one stretch of a crown. */
export class Cell {
  /** The meshes at each level, one a tree that draws the cell this frame. A
   * mesh keeps its cell and level: WebGPU binds an instance buffer for good. */
  private readonly meshes: InstancedMesh[][];
  private readonly used: number[];
  private readonly geometries: BufferGeometry[] = [];
  readonly ball: Sphere;
  private parted?: readonly Cell[];

  /** `part` is what the cell is drawn as; its placements are the cell's `rows`. */
  constructor(private readonly part: InstancedMesh, private readonly levels: readonly Level[], private readonly rows: Rows) {
    this.meshes = levels.map(() => []);
    this.used = levels.map(() => 0);
    const mesh = this.made(levels.length - 1);
    mesh.computeBoundingSphere();
    this.ball = mesh.boundingSphere!.clone();
  }

  private made(level: number): InstancedMesh {
    let geometry = this.geometries[level];
    if (!geometry) {
      const { attributes, index } = this.levels[level].geometry;
      geometry = this.geometries[level] = new BufferGeometry().setIndex(index);
      for (const [name, a] of [...Object.entries(attributes), ...this.rows.others]) geometry.setAttribute(name, a);
    }
    const mesh = new InstancedMesh(geometry, this.part.material, 0);
    mesh.instanceMatrix = this.rows.matrices;
    mesh.instanceColor = this.rows.colours;
    mesh.count = this.rows.matrices.count;
    mesh.frustumCulled = mesh.matrixAutoUpdate = false;
    mesh.customDepthMaterial = this.part.customDepthMaterial;
    mesh.customDistanceMaterial = this.part.customDistanceMaterial;
    mesh.onBeforeRender = this.part.onBeforeRender;
    this.meshes[level].push(mesh);
    return mesh;
  }

  private level(error: number): number {
    const fits = this.levels.findIndex(l => l.error <= error);
    return fits < 0 ? this.levels.length - 1 : fits;
  }

  /** The halves to draw in the cell's place where a leaf may stray `near`
   * metres at its nearest point and `far` at its farthest, or none. */
  halves(near: number, far: number): readonly Cell[] {
    const { matrices } = this.rows, saved = (this.levels[this.level(near)].triangles - this.levels[this.level(far)].triangles) * matrices.count;
    if (saved < WORTH) return [];
    return this.parted ??= half(matrices, all(matrices.count))?.map(own => new Cell(this.part, this.levels, picked(this.rows, own))) ?? [];
  }

  /** The cell's mesh for one more tree whose leaves may stray `error` metres. */
  drawn(error: number, matrix: Matrix4): InstancedMesh {
    const level = this.level(error);
    const mesh = this.meshes[level][this.used[level]++] ?? this.made(level);
    mesh.matrix.copy(matrix);
    mesh.matrixWorldNeedsUpdate = mesh.visible = true;
    return mesh;
  }

  /** Between two frames: nobody draws the cell. */
  clear(): void {
    this.parted?.forEach(cell => cell.clear());
    this.meshes.forEach((meshes, level) => {
      for (const mesh of meshes) mesh.visible = false;
      this.used[level] = 0;
    });
  }

  dispose(): void {
    this.parted?.forEach(cell => cell.dispose());
    for (const mesh of this.meshes.flat()) { mesh.removeFromParent(); mesh.dispose(); }
    for (const geometry of this.geometries) geometry?.dispose();
  }
}

const all = (count: number) => Array.from({ length: count }, (_, i) => i);

/** The leaves or the flowers `part` draws, in cells, which take its
 * placements over: `part` itself draws nothing any more. The levels of its
 * mesh stand coarsest first. */
export function cellsOf(part: InstancedMesh, { indices, levels = [{ indices, error: 0 }] }: Pick<NonNullable<TreeOutput["foliage"]>, "indices" | "levels">): Cell[] {
  const at = new Vector3(), matrices = part.instanceMatrix, { count } = matrices;
  let largest = 0;
  for (let i = 0; i < count; i++) largest = Math.max(largest, at.fromArray(matrices.array, 16 * i).length());
  const own = Object.entries(part.geometry.attributes).filter(([, a]) => perPlacement(a)), rows: Rows = { matrices, colours: part.instanceColor, others: own };
  const ladder = levels.map(level => bare(part.geometry, withStalk(level.indices, indices, levels), level.error * largest)), cells: Cell[] = [];
  const open = [all(count)];
  while (open.length) {
    const group = open.pop()!, halves = half(matrices, group, WIDE);
    if (halves) open.push(...halves);
    else if (group.length) cells.push(new Cell(part, ladder, picked(rows, group)));
  }
  part.count = 0;
  for (const a of [matrices, part.instanceColor, ...own.map(([, a]) => a)]) if (a) letGo(a instanceof InterleavedBufferAttribute ? a.data : a);
  return cells;
}

/** Whether an attribute holds a value a placement, and not a vertex. */
function perPlacement(a: BufferAttribute | InterleavedBufferAttribute): boolean {
  const held: object = a instanceof InterleavedBufferAttribute ? a.data : a;
  return held instanceof InstancedInterleavedBuffer || held instanceof InstancedBufferAttribute;
}

/** Takes the page's copy of what the card holds, or nobody reads again. */
export function letGo(held: BufferAttribute | InterleavedBuffer): void {
  held.array = new (held.array.constructor as new (n: number) => Float32Array)(0);
}

/** `placements` parted across the longest side of the box they stand in, or
 * nothing where that side is at most `wide` metres. */
function half({ array: all }: BufferAttribute, placements: readonly number[], wide = 0): number[][] | undefined {
  const at = new Vector3(), box = new Box3();
  for (const i of placements) box.expandByPoint(at.fromArray(all, 16 * i + 12));
  const sides = box.getSize(new Vector3()).toArray(), side = sides.indexOf(Math.max(...sides));
  if (!(sides[side] > wide)) return undefined;
  const middle = (box.min.getComponent(side) + box.max.getComponent(side)) / 2, low = (i: number) => all[16 * i + 12 + side] <= middle;
  return [placements.filter(low), placements.filter(i => !low(i))];
}

/** `whole` with the triangles of one level, and the normals they give. */
function bare(whole: BufferGeometry, indices: Uint32Array, error: number): Level {
  const geometry = new BufferGeometry();
  for (const [name, a] of Object.entries(whole.attributes)) if (name !== "normal" && !perPlacement(a)) geometry.setAttribute(name, a);
  geometry.setIndex(new BufferAttribute(indices, 1));
  geometry.computeVertexNormals();
  return { error, triangles: indices.length / 3, geometry };
}
