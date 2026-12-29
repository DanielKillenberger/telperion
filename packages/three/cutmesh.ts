/* The meshes of a tree a cut parts: new index lists over the vertices it has,
 * divided triangles, and placements moved out of an instanced mesh. */
import { BufferAttribute, BufferGeometry, InstancedBufferAttribute, InstancedInterleavedBuffer, InstancedMesh, InterleavedBufferAttribute, Object3D, type Mesh, type TypedArray } from "three";

/** How many geometries draw from the same vertices. */
const users = new WeakMap<BufferGeometry, { count: number }>();
/** `geometry` as one that shares its vertices with `pool`: both renderers free
 * what a geometry lists as it goes, so only the last one lists them then. */
function sharing(geometry: BufferGeometry, pool: { count: number }): BufferGeometry {
  pool.count++;
  users.set(geometry, pool);
  const free = geometry.dispose;
  geometry.dispose = () => {
    geometry.dispose = free;
    if (--pool.count) for (const name of Object.keys(geometry.attributes)) geometry.deleteAttribute(name);
    geometry.dispose();
  };
  return geometry;
}
/** Some of the triangles of `from`, from the vertices it has. */
export function some(from: BufferGeometry, index: TypedArray): BufferGeometry {
  let pool = users.get(from);
  if (!pool) sharing(from, pool = { count: 0 });
  const made = new BufferGeometry();
  for (const [name, attribute] of Object.entries(from.attributes)) made.setAttribute(name, attribute);
  made.setIndex(new BufferAttribute(index, 1));
  made.boundingBox = from.boundingBox;
  made.boundingSphere = from.boundingSphere;
  return sharing(made, pool);
}

/** A mesh of cut faces by where each goes, which `ways` tells by its row. */
export function byRow(geometry: BufferGeometry, ways: ReadonlyMap<number, number>): [way: number, geometry: BufferGeometry][] {
  const parts = new Map([...ways.values()].map(way => [way, [] as number[]]));
  if (parts.size === 1) return [[[...parts.keys()][0], geometry]];
  const row = geometry.getAttribute("aCut").array;
  for (const vertex of geometry.index!.array) parts.get(ways.get(row[4 * vertex])!)!.push(vertex);
  const made = [...parts].filter(([, index]) => index.length).map(([way, index]) => [way, some(geometry, Uint32Array.from(index))] as [number, BufferGeometry]);
  geometry.dispose();
  return made;
}

/** `made` drawn as `from` is. */
export function like<M extends Mesh>(made: M, from: Mesh): M {
  Object3D.prototype.copy.call(made, from, false);
  made.customDepthMaterial = from.customDepthMaterial;
  made.customDistanceMaterial = from.customDistanceMaterial;
  made.onBeforeRender = from.onBeforeRender;
  return made;
}
export const bytes = (geometry: BufferGeometry) => Object.values(geometry.attributes).reduce((n, { array }) => n + array.byteLength, 0);
const room = <T extends TypedArray>(of: T, length: number) => new (of.constructor as new (length: number) => T)(length);

/** Milliseconds of work, and bytes to upload, one frame is given. */
const WORK = 3;
export const BYTES = 2e6;
const frame = () => new Promise<void>(done => {
  if (typeof requestAnimationFrame === "undefined" || document.hidden) setTimeout(done);
  else requestAnimationFrame(() => done());
});
/** Runs `work`, each step of which says how many bytes it has made ready, a
 * frame's worth at a time, until the frame that uploads the last is over. */
export async function spread(work: Iterable<number>): Promise<void> {
  let since = performance.now(), ready = 0;
  for (const more of work) {
    ready += more;
    if (performance.now() - since < WORK && ready < BYTES) continue;
    await frame();
    since = performance.now();
    ready = 0;
  }
  if (ready) await frame();
}

/** Points between two vertices each of a geometry (`CutChunk.divided`). */
export type Points = readonly [BufferGeometry, Uint16Array];
/** `count` points in lots of whole triangles, each about as much as a frame uploads. */
export function* pieces(count: number): Iterable<number> {
  for (; count > 0; count -= 12288) yield Math.min(count, 12288);
}
/** `points` as many at a time as `counts` says. */
export function* dealt(points: readonly Points[], counts: Iterable<number>): Iterable<Points[]> {
  const rest = points.slice();
  for (let count of counts) {
    const some: Points[] = [];
    while (count) {
      const [geometry, of] = rest.shift()!, taken = Math.min(count, of.length / 4);
      some.push([geometry, of.subarray(0, 4 * taken)]);
      if (4 * taken < of.length) rest.unshift([geometry, of.subarray(4 * taken)]);
      count -= taken;
    }
    yield some;
  }
}
/** Divided triangles as one mesh, from their points. */
export function divided(points: readonly Points[]): BufferGeometry {
  const count = points.reduce((n, [, of]) => n + of.length / 4, 0), made = new BufferGeometry();
  for (const [name, { array, itemSize, normalized }] of Object.entries(points[0][0].attributes)) {
    const into = room(array, count * itemSize);
    let at = 0;
    for (const [geometry, of] of points) {
      const from = geometry.attributes[name].array, shares = new Float32Array(of.buffer, of.byteOffset, of.length / 2);
      for (let p = 0; p < of.length; p += 4) for (let c = 0; c < itemSize; c++) {
        const a = from[of[p] * itemSize + c], b = from[of[p + 1] * itemSize + c];
        // A limb's name has no middle, and the turn round the bark ends where it starts.
        const share = name === "aLimbId" ? 0 : shares[p / 2 + 1];
        const turn = name === "aBark" && c === 1 && Math.abs(b - a) > 32767 ? 65536 * Math.sign(a - b) : 0;
        into[at++] = a + (b + turn - a) * share;
      }
    }
    made.setAttribute(name, new BufferAttribute(into, itemSize, normalized));
  }
  return made;
}

/** One mesh of leaves or flowers, and which of the held tree's each of its
 * places has. */
export interface Crown { mesh: InstancedMesh; held: Uint32Array }

export function numbered(count: number): Uint32Array {
  const made = new Uint32Array(count);
  for (let k = 0; k < count; k++) made[k] = k;
  return made;
}

/** What holds a row for every placement of a mesh. */
interface Rows { array: TypedArray; width: number; from: InstancedBufferAttribute | InstancedInterleavedBuffer }
export function rows({ instanceMatrix, instanceColor, geometry }: InstancedMesh): Rows[] {
  const all = new Set<Rows["from"]>([instanceMatrix, ...instanceColor ? [instanceColor] : []]);
  for (const attribute of Object.values(geometry.attributes)) {
    if (attribute instanceof InstancedBufferAttribute) all.add(attribute);
    if (attribute instanceof InterleavedBufferAttribute) all.add(attribute.data as InstancedInterleavedBuffer);
  }
  return [...all].map(from => ({ array: from.array, width: from instanceof InstancedBufferAttribute ? from.itemSize : from.stride, from }));
}

/** The placements `slots` of `mesh` as a mesh of their own. */
function copied(mesh: InstancedMesh, slots: Uint32Array): InstancedMesh {
  const own = new Map(rows(mesh).map(({ array, width, from }) => {
    const into = room(array, slots.length * width);
    let at = 0;
    for (const slot of slots) for (let c = slot * width, end = c + width; c < end;) into[at++] = array[c++];
    return [from, from instanceof InstancedBufferAttribute ? new InstancedBufferAttribute(into, width, from.normalized) : new InstancedInterleavedBuffer(into, width)] as const;
  }));
  const geometry = new BufferGeometry();
  for (const [name, of] of Object.entries(mesh.geometry.attributes)) {
    geometry.setAttribute(name, of instanceof InterleavedBufferAttribute
      ? new InterleavedBufferAttribute(own.get(of.data as InstancedInterleavedBuffer) as InstancedInterleavedBuffer, of.itemSize, of.offset, of.normalized)
      : own.get(of as InstancedBufferAttribute) as InstancedBufferAttribute ?? of.clone());
  }
  geometry.setIndex(mesh.geometry.index!.clone());
  const made = like(new InstancedMesh(geometry, mesh.material, 0), mesh);
  made.instanceMatrix = own.get(mesh.instanceMatrix) as InstancedBufferAttribute;
  if (mesh.instanceColor) made.instanceColor = own.get(mesh.instanceColor) as InstancedBufferAttribute;
  made.count = slots.length;
  made.boundingBox = mesh.boundingBox;
  made.boundingSphere = mesh.boundingSphere;
  return made;
}

/** Moves the placements `slots`, in ascending order, out of `crown` into meshes
 * of their own, handing each to `out`. What stands last fills the gap each left. */
export function* moved({ mesh, held }: Crown, slots: Uint32Array, out: (part: Crown) => void): Iterable<number> {
  const all = rows(mesh), size = all.reduce((n, { array, width }) => n + width * array.BYTES_PER_ELEMENT, 0);
  // Gaps as near as this are uploaded in one go, which costs its calls beside its bytes.
  const NEAR = 64, CALLS = 8000 * all.length;
  for (let to = slots.length; to;) {
    let from = to, cost = 0;
    const spans: [number, number][] = [];
    for (; from && cost < BYTES / 2; from--) {
      const slot = slots[from - 1], span = spans.at(-1);
      if (span && span[0] - slot < NEAR) {
        cost += size * (1 + span[0] - slot);
        span[0] = slot;
      } else {
        cost += 2 * size + CALLS;
        spans.push([slot, slot + 1]);
      }
    }
    const own = slots.subarray(from, to);
    out({ mesh: copied(mesh, own), held: own.map(slot => held[slot]) });
    // From the last on, so that whatever stands behind a gap is one that stays.
    for (let k = own.length; k--;) {
      const slot = own[k], end = --mesh.count;
      held[slot] = held[end];
      for (const { array, width } of all) array.copyWithin(slot * width, end * width, (end + 1) * width);
    }
    for (const { from, width } of all) {
      for (const [start, end] of spans) if (start < mesh.count) from.addUpdateRange(start * width, (Math.min(end, mesh.count) - start) * width);
      if (from.updateRanges.length) from.needsUpdate = true;
    }
    to = from;
    yield cost;
  }
}
